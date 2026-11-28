#!/usr/bin/env python3
"""Opt-in native Pocket playback, stop and owner-exit checks on this Mac."""
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parent.parent
HELPER = Path(os.environ.get("POLYMATH_POCKET_HELPER", ROOT / "target/pocket-speech-qa/PolymathPocketSpeech"))
VOICE = Path.home() / "Library/Application Support/Polymath/PocketTTS/samantha.safetensors"


def children(pid):
    rows = subprocess.check_output(["ps", "-axo", "pid=,ppid="], text=True)
    return [int(p) for line in rows.splitlines() for p, parent in [line.split()] if int(parent) == pid]


def alive(pid):
    try:
        os.kill(pid, 0)
        return True
    except ProcessLookupError:
        return False


def main():
    receipts = []
    with tempfile.TemporaryDirectory(prefix="polymath-pocket-qa-") as folder:
        root = Path(folder)
        for action in ("finish", "stop", "owner_exit", "stop_during_startup"):
            text = root / f"{action}.txt"
            state = root / f"{action}.json"
            text.write_text("This is a quick test of the new local reading voice. " * (1 if action == "finish" else 60))
            owner = subprocess.Popen(["/bin/sleep", "60"]) if action == "owner_exit" else None
            started = time.monotonic()
            with (root / f"{action}.log").open("w") as log:
                process = subprocess.Popen(
                    [str(HELPER), "--text", str(text), "--voice", str(VOICE),
                     "--state", str(state), "--parent-pid", str(owner.pid if owner else os.getpid()),
                     "--rate", "0.85"], stdout=log, stderr=log,
                )
                runtime = []
                try:
                    if action == "stop_during_startup":
                        # Wait for the model child, but do not wait for playback.
                        deadline = time.monotonic() + 10
                        while time.monotonic() < deadline and not runtime:
                            runtime = children(process.pid)
                            time.sleep(0.001)
                        assert runtime, "Missing runtime during startup"
                        process.terminate(); process.wait(timeout=3)
                        assert not any(alive(pid) for pid in runtime), "Startup left a runtime"
                        receipts.append({"action": action, "runtime_reaped": True})
                        continue
                    deadline = time.monotonic() + 15
                    while time.monotonic() < deadline:
                        assert process.poll() is None, (root / f"{action}.log").read_text()
                        if state.exists() and json.loads(state.read_text()).get("phase") == "speaking":
                            break
                        time.sleep(0.01)
                    else:
                        raise AssertionError("Playback did not start within 15 seconds")
                    first = time.monotonic() - started
                    runtime = children(process.pid)
                    assert runtime, "Missing owned runtime"
                    stopped = time.monotonic()
                    if action == "stop":
                        process.terminate()
                    elif owner:
                        owner.terminate(); owner.wait(timeout=2)
                    process.wait(timeout=20 if action == "finish" else 3)
                    assert process.returncode == 0, state.read_text()
                    assert not any(alive(pid) for pid in runtime), "Runtime survived its owner"
                    receipts.append({"action": action, "helper_to_playback_state_seconds": round(first, 4),
                                     "finish_or_stop_seconds": round(time.monotonic() - stopped, 4),
                                     "runtime_reaped": True})
                finally:
                    if process.poll() is None:
                        process.terminate(); process.wait(timeout=5)
                    if owner and owner.poll() is None:
                        owner.terminate(); owner.wait(timeout=2)
    output = ROOT / "target/pocket-speech-qa/smoke-results.json"
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(json.dumps(receipts, indent=2) + "\n")
    print(json.dumps(receipts, indent=2))


if __name__ == "__main__":
    main()
