#!/usr/bin/env python3
"""Verify the Mac installer guard with private native processes and bundle renames."""
from contextlib import contextmanager
import os
from pathlib import Path
import plistlib
import runpy
import shutil
import signal
import subprocess
import sys
import tempfile

guard = runpy.run_path(str(Path(__file__).with_name("check-mac-upgrade.py")))
check = guard["check_upgrade"]


@contextmanager
def running(executable, *args):
    with subprocess.Popen([executable, *args]) as process:
        try:
            yield process.pid
        finally:
            process.terminate()


@contextmanager
def orphaned(executable, installed, *args):
    # Keep the original argv and executable inode while the launcher exits.
    launcher = """
import os, subprocess, sys
child = subprocess.Popen([sys.argv[1], sys.argv[2], str(os.getpid()), *sys.argv[3:]],
                         stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                         stderr=subprocess.DEVNULL, start_new_session=True)
print(child.pid)
"""
    pid = int(subprocess.check_output([sys.executable, "-c", launcher, executable, *args], text=True))
    try:
        yield pid
    finally:
        if pid in guard["legacy_processes"](installed):
            os.kill(pid, signal.SIGTERM)


def make_executable(source, destination):
    destination.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, destination)
    destination.chmod(0o700)
    return destination


def test_upgrade(folder):
    fixture = folder / "fixture"
    subprocess.run(["/usr/bin/clang", "-x", "c", "-", "-o", fixture],
                   input="#include <unistd.h>\nint main(void) { sleep(30); return 0; }\n",
                   text=True, check=True, capture_output=True)
    subprocess.run(["/usr/bin/codesign", "--force", "--sign", "-", "--identifier", "local.polymath.app", fixture],
                   check=True, capture_output=True)
    installed = folder / "Polymath.app"
    macos = installed / "Contents/MacOS"
    legacy_main = make_executable(fixture, macos / "Polymath")
    helper = make_executable(fixture, macos / "PolymathGlobalDictation")
    (macos.parent / "Info.plist").write_bytes(plistlib.dumps({"CFBundleIdentifier": "local.polymath.app"}))
    assert check(installed, True) == []
    with running(legacy_main) as main_pid:
        assert check(installed, True) == [main_pid]
    with running(helper, "--clipboard", str(os.getpid())) as attached_pid:
        assert check(installed, True) == [attached_pid]
    with orphaned(helper, installed, "--dictation") as wrong_mode:
        assert check(installed, True) == [wrong_mode]
    with orphaned(helper, installed, "--clipboard") as parked:
        with running(legacy_main) as main_pid:
            assert check(installed, True) == sorted([main_pid, parked])
        assert check(installed, False) == [parked]
        installed.rename(folder / ".Polymath-rollback-delivery-test.app")
        main = make_executable(fixture, macos / "Polymath")
        nested = make_executable(fixture, installed / "Contents/Helpers/Polymath Shortcuts.app/Contents/MacOS/PolymathGlobalDictation")
        with running(main) as new_main, running(nested, "--clipboard", str(os.getpid())) as new_menu:
            assert check(installed, False) == [parked]
            assert check(installed, True) == []
            assert guard["mapped_pids"]([main, nested]) == sorted([new_main, new_menu])


if __name__ == "__main__":
    if sys.platform != "darwin":
        raise SystemExit("This native regression requires macOS.")
    with tempfile.TemporaryDirectory(prefix="polymath upgrade check ") as folder:
        test_upgrade(Path(folder))
    print("Passed legacy app deferral, attached and wrong-mode preservation, "
          "detached standby retirement after a bundle rename, and nested-helper preservation.")
