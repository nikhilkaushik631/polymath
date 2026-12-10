#!/usr/bin/env python3
"""Tiny local macOS staging regressions; no DMG, Cargo or app launch."""
import errno
import importlib.util
import os
from pathlib import Path
import plistlib
import shutil
import stat
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("stage_dmg", ROOT / "packaging/stage_dmg.py")
staging = importlib.util.module_from_spec(spec)
spec.loader.exec_module(staging)


def set_attribute(path, name, value):
    subprocess.run(["/usr/bin/xattr", "-wx", name, value.hex(), str(path)], check=True)


def get_attribute(path, name):
    value = subprocess.check_output(["/usr/bin/xattr", "-px", name, str(path)], text=True)
    return bytes.fromhex(value)


@unittest.skipUnless(sys.platform == "darwin", "macOS copyfile/signing test")
class StagingTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="polymath-stage-test-")
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.source = self.root / "Example.app"
        self.destination = self.root / "staged.app"
        self.resources = self.source / "Contents/Resources"
        self.resources.mkdir(parents=True)
        self.file = self.resources / "data.txt"
        self.file.write_bytes(b"original resource\n")
        self.file.chmod(0o640)
        os.utime(self.file, ns=(1_600_000_000_000_000_000,) * 2)
        set_attribute(self.file, "com.polymath.stage-test", b"metadata")
        set_attribute(self.resources, "com.polymath.stage-test", b"directory")
        (self.resources / "alias").symlink_to("data.txt")
        (self.resources / "dangling").symlink_to("not-present")

    def assert_metadata(self):
        destination = self.destination / "Contents/Resources"
        self.assertEqual((destination / "data.txt").read_bytes(), self.file.read_bytes())
        self.assertEqual(stat.S_IMODE((destination / "data.txt").stat().st_mode), 0o640)
        self.assertEqual((destination / "data.txt").stat().st_mtime_ns, self.file.stat().st_mtime_ns)
        self.assertEqual(get_attribute(destination / "data.txt", "com.polymath.stage-test"), b"metadata")
        self.assertEqual(get_attribute(destination, "com.polymath.stage-test"), b"directory")
        self.assertEqual(os.readlink(destination / "alias"), "data.txt")
        self.assertEqual(os.readlink(destination / "dangling"), "not-present")
        self.assertNotEqual((destination / "data.txt").stat().st_ino, self.file.stat().st_ino)

    def test_forced_clone_preserves_metadata_symlinks_and_independence(self):
        # An external link must remain a link, not materialize its target.
        external = self.root / "outside.txt"
        external.write_bytes(b"outside")
        (self.resources / "external").symlink_to(external)
        set_attribute(self.file, "com.apple.ResourceFork", b"synthetic resource fork")
        subprocess.run(["/bin/chmod", "+a", "everyone allow read", str(self.file)], check=True)
        result = staging.stage(self.source, self.destination, reserve=0)
        self.assertEqual(result["method"], "clone")
        self.assert_metadata()
        clone = self.destination / "Contents/Resources/data.txt"
        def acl(path):
            return subprocess.check_output(["/bin/ls", "-le", str(path)], text=True).splitlines()[1:]
        self.assertEqual(acl(clone), acl(self.file))
        self.assertEqual(get_attribute(clone, "com.apple.ResourceFork"), b"synthetic resource fork")
        self.assertEqual(os.readlink(clone.parent / "external"), str(external))
        clone.write_bytes(b"clone changed")
        set_attribute(clone, "com.polymath.stage-test", b"changed")
        clone.chmod(0o600)
        self.assertEqual(self.file.read_bytes(), b"original resource\n")
        self.assertEqual(get_attribute(self.file, "com.polymath.stage-test"), b"metadata")
        self.assertEqual(stat.S_IMODE(self.file.stat().st_mode), 0o640)
        self.assertEqual(external.read_bytes(), b"outside")

    def test_fallback_rechecks_space_before_copy_and_removes_partial_clone(self):
        entries, payload = staging.inventory(self.source)
        clone_need = payload + 128 * 1024**2 + len(entries) * 16_384
        disk = shutil._ntuple_diskusage(10**10, 0, clone_need)
        def unsupported(_source, destination, _entries):
            (destination / "partial").write_bytes(b"temporary")
            raise OSError(errno.EXDEV, "Cross-device fixture")
        with patch.object(staging, "clone_tree", side_effect=unsupported), \
                patch.object(staging.shutil, "disk_usage", return_value=disk), \
                patch.object(staging.subprocess, "run") as copy:
            with self.assertRaisesRegex(RuntimeError, "full-copy fallback"):
                staging.stage(self.source, self.destination, reserve=0)
            copy.assert_not_called()
        self.assertFalse(self.destination.exists())
        self.assertEqual(self.file.read_bytes(), b"original resource\n")

    def test_fallback_copy_preserves_metadata_without_hardlinks(self):
        with patch.object(staging, "clone_tree", side_effect=OSError(errno.ENOTSUP, "fixture")):
            result = staging.stage(self.source, self.destination, reserve=0)
        self.assertEqual(result["method"], "copy")
        self.assertEqual(result["fallback_errno"], errno.ENOTSUP)
        self.assert_metadata()
        (self.destination / "Contents/Resources/data.txt").write_bytes(b"independent")
        self.assertEqual(self.file.read_bytes(), b"original resource\n")

    def test_real_io_failure_does_not_fallback(self):
        with patch.object(staging, "clone_tree", side_effect=OSError(errno.EIO, "fixture")), \
                patch.object(staging.subprocess, "run") as copy:
            with self.assertRaises(OSError):
                staging.stage(self.source, self.destination, reserve=0)
            copy.assert_not_called()
        self.assertFalse(self.destination.exists())

    def test_failed_fallback_removes_only_owned_partial_tree(self):
        def failed_copy(*_args, **_kwargs):
            self.destination.mkdir()
            (self.destination / "partial").write_bytes(b"partial")
            raise subprocess.CalledProcessError(1, ["ditto"])
        with patch.object(staging, "clone_tree", side_effect=OSError(errno.ENOTSUP, "fixture")), \
                patch.object(staging.subprocess, "run", side_effect=failed_copy):
            with self.assertRaises(subprocess.CalledProcessError):
                staging.stage(self.source, self.destination, reserve=0)
        self.assertFalse(self.destination.exists())
        self.assertEqual(self.file.read_bytes(), b"original resource\n")

    def test_restrictive_directory_acl_and_mode_cleanup_never_changes_source(self):
        subprocess.run(["/bin/chmod", "+a", "everyone deny delete,delete_child",
                        str(self.resources)], check=True)
        self.resources.chmod(0o500)
        self.addCleanup(subprocess.run, ["/bin/chmod", "-N", str(self.resources)], check=True)
        self.addCleanup(self.resources.chmod, 0o700)
        real_clone = staging.clone_tree
        def fail_after_metadata(source, destination, entries):
            real_clone(source, destination, entries)
            raise OSError(errno.EIO, "failure after copying restrictive metadata")
        with patch.object(staging, "clone_tree", side_effect=fail_after_metadata):
            with self.assertRaises(OSError):
                staging.stage(self.source, self.destination, reserve=0)
        self.assertFalse(self.destination.exists())
        self.assertEqual(stat.S_IMODE(self.resources.stat().st_mode), 0o500)
        source_acl = subprocess.check_output(["/bin/ls", "-lde", str(self.resources)], text=True)
        self.assertIn("deny delete,delete_child", source_acl)
        self.assertEqual(self.file.read_bytes(), b"original resource\n")

    def test_successful_stage_cleanup_does_not_follow_external_link(self):
        outside = self.root / "outside"
        outside.mkdir()
        (outside / "keep").write_bytes(b"keep")
        (self.resources / "external").symlink_to(outside)
        staging.stage(self.source, self.destination, reserve=0)
        result = subprocess.run([sys.executable, str(ROOT / "packaging/stage_dmg.py"),
                                 "--cleanup", str(self.destination)], capture_output=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertFalse(self.destination.exists())
        self.assertEqual((outside / "keep").read_bytes(), b"keep")
        self.assertTrue((self.resources / "external").is_symlink())

    def test_source_change_before_fallback_refuses_copy(self):
        def changed_source(_source, _destination, _entries):
            self.file.write_bytes(b"source grew during operation")
            raise OSError(errno.ENOTSUP, "fixture")
        with patch.object(staging, "clone_tree", side_effect=changed_source), \
                patch.object(staging.subprocess, "run") as copy:
            with self.assertRaisesRegex(RuntimeError, "Source bundle changed"):
                staging.stage(self.source, self.destination, reserve=0)
            copy.assert_not_called()
        self.assertFalse(self.destination.exists())

    def test_source_change_after_clone_rejects_and_cleans_output(self):
        real_clone = staging.clone_tree
        def changed_source(source, destination, entries):
            real_clone(source, destination, entries)
            self.file.write_bytes(b"changed source")
        with patch.object(staging, "clone_tree", side_effect=changed_source):
            with self.assertRaisesRegex(RuntimeError, "Source bundle changed"):
                staging.stage(self.source, self.destination, reserve=0)
        self.assertFalse(self.destination.exists())

    def test_existing_destination_inside_source_and_special_files_refused(self):
        self.destination.mkdir()
        marker = self.destination / "keep"
        marker.write_bytes(b"keep")
        with self.assertRaises(FileExistsError):
            staging.stage(self.source, self.destination, reserve=0)
        self.assertEqual(marker.read_bytes(), b"keep")
        with self.assertRaises(ValueError):
            staging.stage(self.source, self.source / "nested", reserve=0)
        os.mkfifo(self.resources / "fifo")
        with self.assertRaisesRegex(ValueError, "file type"):
            staging.stage(self.source, self.root / "other", reserve=0)
        self.assertFalse((self.root / "other").exists())

    def test_initial_space_gate_creates_no_tree(self):
        with patch.object(staging.shutil, "disk_usage", return_value=shutil._ntuple_diskusage(1, 1, 0)):
            with self.assertRaisesRegex(RuntimeError, "clone staging"):
                staging.stage(self.source, self.destination, reserve=0)
        self.assertFalse(self.destination.exists())

    def test_signed_tiny_bundle_stays_valid_after_clone(self):
        (self.resources / "dangling").unlink()
        macos = self.source / "Contents/MacOS"
        macos.mkdir()
        shutil.copyfile("/bin/echo", macos / "Example")
        (macos / "Example").chmod(0o755)
        with (self.source / "Contents/Info.plist").open("wb") as stream:
            plistlib.dump({"CFBundleExecutable": "Example", "CFBundleIdentifier": "local.polymath.staging-test",
                          "CFBundlePackageType": "APPL", "CFBundleVersion": "1"}, stream)
        subprocess.run(["/usr/bin/codesign", "--force", "--sign", "-", "--timestamp=none",
                        str(self.source)], check=True, capture_output=True)
        self.assertEqual(staging.stage(self.source, self.destination, reserve=0)["method"], "clone")
        for bundle in [self.source, self.destination]:
            subprocess.run(["/usr/bin/codesign", "--verify", "--strict", "--deep", str(bundle)],
                           check=True, capture_output=True)


if __name__ == "__main__":
    unittest.main(verbosity=2)
