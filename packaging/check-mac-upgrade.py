#!/usr/bin/env python3
"""Guard the Mac app swap. Only install mode may retire a detached legacy menu."""
import argparse
import ctypes
import os
from pathlib import Path
import plistlib
import signal
import subprocess
import sys
import time
from xml.parsers.expat import ExpatError


def legacy_helpers(installed):
    bundles = [installed, *sorted(installed.parent.glob(".Polymath-rollback-delivery-*.app"))]
    helpers = [bundle / "Contents/MacOS/PolymathGlobalDictation" for bundle in bundles]
    return [helper for helper in helpers if helper.is_file() and not helper.is_symlink()]


def mapped_pids(files):
    if not files:
        return []
    # lsof matches the Mach-O vnode even after the enclosing app is renamed.
    result = subprocess.run(
        ["/usr/sbin/lsof", "-nP", "-a", "-d", "txt", "-t", "--", *files],
        capture_output=True, text=True, timeout=15,
    )
    if result.returncode not in (0, 1) or result.stderr.strip():
        raise RuntimeError(result.stderr.strip() or f"lsof exited with {result.returncode}")
    return sorted({int(pid) for pid in result.stdout.split()})


def legacy_processes(installed):
    helpers = legacy_helpers(installed)
    mains = [helper.with_name("Polymath") for helper in helpers]
    return mapped_pids(helpers + [main for main in mains if main.is_file()])


def clipboard_invocation(pid, allowed_paths):
    # Darwin KERN_PROCARGS2 gives exact argv boundaries even for paths with
    # spaces. Read only this already identified helper. Never log argv or env.
    mib = (ctypes.c_int * 3)(1, 49, pid)
    size = ctypes.c_size_t(os.sysconf("SC_ARG_MAX"))
    buffer = ctypes.create_string_buffer(size.value)
    libc = ctypes.CDLL(None, use_errno=True)
    if libc.sysctl(mib, 3, buffer, ctypes.byref(size), None, 0) != 0:
        return False
    data = buffer.raw[:size.value]
    argc = int.from_bytes(data[:4], sys.byteorder, signed=True)
    image, separator, rest = data[4:].partition(b"\0")
    if not separator or argc < 3 or os.fsdecode(image) not in allowed_paths:
        return False
    args = rest.lstrip(b"\0").split(b"\0", 3)
    return (len(args) >= 3 and os.fsdecode(args[0]) in allowed_paths and
            args[1] == b"--clipboard" and args[2].isdigit() and int(args[2]) > 1)


def detached_identity(installed):
    pids = legacy_processes(installed)
    if len(pids) != 1:
        return None
    pid = pids[0]
    helpers = [path for path in legacy_helpers(installed) if mapped_pids([path]) == [pid]]
    if len(helpers) != 1:
        return None
    helper = helpers[0]
    result = subprocess.run(["/bin/ps", "-p", str(pid), "-o", "uid=,ppid=,lstart="],
                            capture_output=True, text=True, timeout=5)
    fields = result.stdout.strip().split(None, 2)
    if result.returncode or len(fields) != 3 or fields[:2] != [str(os.getuid()), "1"]:
        return None
    bundle_plist = helper.parents[1] / "Info.plist"
    try:
        with bundle_plist.open("rb") as stream:
            bundle_id = plistlib.load(stream).get("CFBundleIdentifier")
    except (OSError, ExpatError, plistlib.InvalidFileException):
        return None
    if bundle_id != "local.polymath.app":
        return None
    signature = subprocess.run(["/usr/bin/codesign", "--verify", "--strict",
                                '-R=identifier "local.polymath.app"', str(helper)],
                               capture_output=True, timeout=10)
    if signature.returncode:
        return None
    paths = {str(helper), str(installed / "Contents/MacOS/PolymathGlobalDictation")}
    if not clipboard_invocation(pid, paths):
        return None
    info = helper.stat()
    return pid, fields[2], info.st_dev, info.st_ino


def check_upgrade(installed, retire):
    if retire:
        identity = detached_identity(installed)
        if identity is not None and detached_identity(installed) == identity:
            try:
                os.kill(identity[0], signal.SIGTERM)
            except ProcessLookupError:
                pass
            deadline = time.monotonic() + 3
            while identity[0] in legacy_processes(installed) and time.monotonic() < deadline:
                time.sleep(0.1)
    return legacy_processes(installed)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--retire-standby", action="store_true",
                        help="Before installing, stop a positively identified orphaned legacy menu helper.")
    args = parser.parse_args()
    if sys.platform != "darwin":
        print("This check requires macOS.", file=sys.stderr)
        return 1
    try:
        pids = check_upgrade(Path("/Applications/Polymath.app"), args.retire_standby)
    except (OSError, ValueError, RuntimeError, plistlib.InvalidFileException, subprocess.TimeoutExpired) as error:
        print(f"Could not verify the running Mac installation: {error}", file=sys.stderr)
        return 1
    if pids:
        print("Update deferred. A previous Polymath app or menu helper is running "
              f"(PID {', '.join(map(str, pids))}). Save your work and press Command+Q. "
              "If only the menu icon is visible, choose Quit Polymath there.", file=sys.stderr)
        return os.EX_TEMPFAIL
    print("Mac upgrade check passed.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
