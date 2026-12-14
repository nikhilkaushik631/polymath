#!/usr/bin/env python3
"""Exercise actual clipboard SwiftUI rows with owned-window events/named boards.

Default: no global clicks, clipboard capture, user history, hotkeys or external paste.
POLYMATH_TEST_NATIVE_PASTE=1 also tests PID-targeted paste into an owned synthetic
editor, preserving/restoring the system clipboard in memory without logging it.
"""
from pathlib import Path
import os
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]


def main():
    with tempfile.TemporaryDirectory(prefix="polymath-clipboard-interaction-") as directory:
        folder = Path(directory)
        source = folder / "ClipboardWithTests.swift"
        source.write_text(
            (ROOT / "packaging/PolymathClipboard.swift").read_text()
            + "\n" + (ROOT / "tests/ClipboardInteraction.swift").read_text()
        )
        binary = folder / "ClipboardInteraction"
        subprocess.run([
            "/usr/bin/swiftc", "-O", "-parse-as-library", str(source),
            str(ROOT / "packaging/PolymathReadAloud.swift"), "-o", str(binary),
        ], check=True, timeout=120)
        subprocess.run([str(binary)], check=True, timeout=20)
        if os.environ.get("POLYMATH_TEST_NATIVE_PASTE") == "1":
            target_binary = folder / "PolymathPasteTarget"
            output = folder / "pasted.txt"
            subprocess.run(["/usr/bin/swiftc", "-O",
                            str(ROOT / "tests/GlobalDictationTarget.swift"),
                            "-o", str(target_binary)], check=True, timeout=120)
            subprocess.run(["/usr/bin/codesign", "--force", "--sign",
                            "Polymath Local Code Signing", "--identifier", "local.polymath.app",
                            str(binary)], check=True)
            target = subprocess.Popen([str(target_binary), str(output)])
            try:
                deadline = time.monotonic() + 10
                while not output.exists():
                    assert target.poll() is None and time.monotonic() < deadline
                    time.sleep(0.1)
                time.sleep(0.2)
                environment = dict(os.environ, POLYMATH_PASTE_QA_PID=str(target.pid),
                                   POLYMATH_PASTE_QA_OUTPUT=str(output),
                                   POLYMATH_CLIPBOARD_DIR=str(folder / "history"))
                subprocess.run([str(binary)], env=environment, check=True, timeout=15)
            finally:
                target.terminate()
                target.wait(timeout=5)


if __name__ == "__main__":
    main()
