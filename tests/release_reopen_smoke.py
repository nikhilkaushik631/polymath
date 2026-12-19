#!/usr/bin/env python3
"""Check Finder and the menu-only helper without an agent-control endpoint."""
import argparse
import json
import os
import plistlib
import uuid
from pathlib import Path
import subprocess
import tempfile
import time

from menu_lifecycle_fixture import OwnedBundle

ROOT = Path(__file__).resolve().parent.parent
source = Path(os.environ.get("POLYMATH_TEST_APP", ROOT / "dist/Polymath.app"))

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--dock", action="store_true", help="Also press the actual Dock tile. Requires recent apps to be visible.")
options = parser.parse_args()

REGISTRAR = "/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister"


def isolate_finder_identity(bundle, profile):
    # The shell, Finder and menu helper must each resolve only the disposable app.
    # Keep the embedded ID's byte length so the Mach-O section offsets stay valid.
    main_id = "qa.pmath." + uuid.uuid4().hex[:9]
    agent_id = main_id + ".agent"
    agent = bundle.path / "Contents/Helpers/Polymath Shortcuts.app"
    executable = agent / "Contents/MacOS/PolymathGlobalDictation"
    for path, identifier in [(bundle.path, main_id), (agent, agent_id)]:
        manifest = path / "Contents/Info.plist"
        info = plistlib.loads(manifest.read_bytes())
        if path == bundle.path:
            info["LSEnvironment"] = profile
            info.pop("CFBundleDocumentTypes", None)
        else:
            before = ("<string>" + info["CFBundleIdentifier"] + "</string>").encode()
            after = ("<string>" + identifier + "</string>").encode()
            original = executable.read_bytes()
            assert before in original and len(before) == len(after)
            executable.write_bytes(original.replace(before, after))
        info["CFBundleIdentifier"] = identifier
        manifest.write_bytes(plistlib.dumps(info))
    for path in [agent, bundle.path]:
        subprocess.run(["/usr/bin/codesign", "--force", "--sign", "-", "--identifier", main_id, str(path)],
                       check=True, capture_output=True, timeout=45)
    subprocess.run(["/usr/bin/codesign", "--verify", "--deep", "--strict", str(bundle.path)], check=True)
    return main_id, agent_id, agent


# Launch Services excludes the system temporary directory from normal ID lookup.
support = Path.home() / "Library/Application Support"
with tempfile.TemporaryDirectory(prefix="Polymath-Finder-QA-", dir=support) as temporary:
    folder = Path(temporary)
    bundle = OwnedBundle(source, folder)
    sender = folder / "send_open_event"
    subprocess.run(["/usr/bin/swiftc", str(ROOT / "tests/send_open_event.swift"),
                    "-o", str(sender)], check=True, timeout=30)
    prefs = folder / "preferences.json"
    prefs.write_text(json.dumps({"clipboard_enabled":False, "global_dictation":False,
        "reduce_motion":True, "read_aloud_shortcut":"disabled", "reader_shortcut":"disabled"}))
    settings = {"POLYMATH_DATA_DIR":str(folder / "app-data"), "POLYMATH_PREFS_PATH":str(prefs),
                "POLYMATH_CLIPBOARD_DIR":str(folder / "clips")}
    env = {**os.environ, **settings}
    env.pop("POLYMATH_NO_PREFS", None)

    main_id, agent_id, agent = isolate_finder_identity(bundle, settings)

    def send(pid, operation):
        deadline = time.monotonic() + 5
        while True:
            result = subprocess.run([str(sender), str(pid), operation], timeout=12, capture_output=True)
            if operation != "--close-window" or result.returncode != 3 or time.monotonic() >= deadline:
                if result.returncode:
                    raise AssertionError(f"{operation} on fixture {pid}: {result.stderr.decode().strip()}")
                return
            # WindowServer can publish the first surface before AppKit publishes its AX close button.
            time.sleep(.2)

    def wait_state(pid, predicate):
        deadline = time.monotonic() + 25
        while pid in bundle.processes():
            state = json.loads(subprocess.check_output([str(sender), str(pid), "--state"], text=True))
            if predicate(state):
                return
            if time.monotonic() >= deadline:
                raise AssertionError(f"Unexpected window state for fixture process {pid}: {state}")
            time.sleep(.2)
        raise AssertionError(f"Test process {pid} exited before its expected window state")

    def foreground(state):
        return (state["visible"] == 1 and state["front"] and state["policy"] == 0
                and state["bundleID"] == main_id and state["bundlePath"] == str(bundle.path))

    def wait_reopened(parked):
        deadline = time.monotonic() + 30
        while time.monotonic() < deadline:
            owned = bundle.processes()
            if parked not in owned and sorted(owned.values()) == ["Polymath", "PolymathGlobalDictation"]:
                main = next(pid for pid, name in owned.items() if name == "Polymath")
                wait_state(main, foreground)
                return main, owned
            time.sleep(.2)
        raise AssertionError(f"Expected the standby helper to hand off: {owned}")

    def press_dock_tile():
        deadline = time.monotonic() + 5
        while True:
            result = subprocess.run([str(sender), "--dock-open", str(bundle.path)], capture_output=True, timeout=10)
            if result.returncode == 0:
                return
            if result.returncode != 3 or time.monotonic() >= deadline:
                raise AssertionError(result.stderr.decode().strip())
            time.sleep(.2)

    with (folder / "test.log").open("w") as log:
        process = subprocess.Popen([str(bundle.bin_dir / "Polymath")], env=env, stdout=log, stderr=log)
        try:
            subprocess.run([REGISTRAR, "-f", str(bundle.path)], check=True, capture_output=True)
            bundle.wait_processes(["Polymath","PolymathGlobalDictation"])
            send(process.pid, "--reopen")
            wait_state(process.pid, foreground)
            send(process.pid, "--hide")
            wait_state(process.pid, lambda state: state["hidden"] and state["visible"] == 0)
            send(process.pid, "--reopen")
            wait_state(process.pid, foreground)
            send(process.pid, "--close-window")
            assert process.wait(timeout=15) == 0
            parked = next(iter(bundle.wait_processes(["PolymathGlobalDictation"])))

            wait_state(parked, lambda s: s["bundleID"] == agent_id and s["bundlePath"] == str(agent)
                       and s["visible"] == 0 and s["policy"] == 1)
            subprocess.run(["/usr/bin/open", "-b", main_id], check=True, timeout=15)
            main, owned = wait_reopened(parked)
            assert main != process.pid
            # A second ordinary Finder open must keep this same single primary window.
            subprocess.run(["/usr/bin/open", str(bundle.path)], check=True, timeout=15)
            time.sleep(.5)
            wait_state(main, foreground)
            assert bundle.wait_processes(["Polymath","PolymathGlobalDictation"]) == owned
            send(main, "--close-window")
            parked = next(iter(bundle.wait_processes(["PolymathGlobalDictation"])))
            if options.dock:
                for _ in range(2):
                    press_dock_tile()
                    main, owned = wait_reopened(parked)
                    press_dock_tile()
                    time.sleep(.6)
                    wait_state(main, foreground)
                    assert bundle.wait_processes(["Polymath", "PolymathGlobalDictation"]) == owned
                    send(main, "--close-window")
                    parked = next(iter(bundle.wait_processes(["PolymathGlobalDictation"])))
                print("PASS: two red-close/Dock relaunches and duplicate tile presses, one foreground window.", flush=True)
            send(parked, "--standby-open")
            new_main, _ = wait_reopened(parked)
            send(new_main, "--close-window")
            final = next(iter(bundle.wait_processes(["PolymathGlobalDictation"])))
            send(final, "--menu-quit")
            bundle.wait_processes([])
            print("PASS: native hide/reopen, red-button exit without control, Launch Services handoff to one main window and helper, and actual menu-only Quit.", flush=True)
        finally:
            if process.poll() is None:
                process.terminate()
                try:
                    process.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait(timeout=5)
            bundle.stop()
            subprocess.run([REGISTRAR, "-u", str(bundle.path)], capture_output=True, timeout=15)
