"""Keep native lifecycle tests scoped to executable paths in an APFS clone."""
import os
from pathlib import Path
import signal
import subprocess
import time


class OwnedBundle:
    def __init__(self, source, folder):
        self.path = folder / "Polymath.app"
        subprocess.run(["/bin/cp", "-cR", str(source), str(self.path)], check=True, timeout=60)
        self.bin_dir = (self.path / "Contents/MacOS").resolve()

    def processes(self):
        # Track the executable, even after launchd adopts a helper or starts a
        # new main process. A user's other copy shares our bundle identifier.
        lines = subprocess.check_output(["/bin/ps", "-axww", "-o", "pid=,comm="], text=True)
        owned = {}
        for line in lines.splitlines():
            parts = line.strip().split(None, 1)
            if len(parts) == 2 and self.path.parent.name in parts[1]:
                executable = Path(parts[1]).resolve()
                if executable.is_relative_to(self.path.resolve()):
                    owned[int(parts[0])] = executable.name
        return owned

    def wait_processes(self, expected, seconds=25):
        deadline = time.monotonic() + seconds
        while True:
            owned = self.processes()
            if sorted(owned.values()) == sorted(expected):
                return owned
            if time.monotonic() >= deadline:
                raise AssertionError(f"Expected {expected} in private app bundle, found {owned}")
            time.sleep(.15)

    def stop(self):
        # Never signal a process selected by the shared app name or bundle ID.
        for sig in (signal.SIGTERM, signal.SIGKILL):
            for pid in self.processes():
                try:
                    os.kill(pid, sig)
                except ProcessLookupError:
                    pass
            for _ in range(20):
                if not self.processes():
                    return
                time.sleep(.1)
        assert not self.processes(), "A test-owned process survived cleanup"
