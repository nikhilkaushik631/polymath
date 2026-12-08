#!/usr/bin/env python3
"""Utilities acceptance against an explicitly supplied, already-built Mac binary.

Example: python3 tests/utilities_native.py --binary /absolute/path/to/polymath

Reuses existing native helpers; never compiles them. Uses synthetic inputs and
one owned --mobile-preview process. Native pointer/capture permissions must
already exist. This replaces the clipboard with a synthetic fixture before its
clipboard check; it never reads, backs up, logs or restores previous contents.
Desktop phone previews are not Android device tests.
"""
from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import stat
import subprocess
import sys
import tempfile
import time

from native_ui_helper import Native

ROOT = Path(__file__).resolve().parents[1]
HELPERS = ROOT / "artifacts/mobile-shell-native"
CLIPBOARD = r"""
ObjC.import('AppKit');
function run(argv) {
    var board = $.NSPasteboard.generalPasteboard;
    if (argv[0] === 'initialize') {
        board.clearContents;
        if (!board.setStringForType($('Polymath synthetic clipboard fixture'), $.NSPasteboardTypeString)) {
            throw Error('Could not initialize synthetic clipboard fixture');
        }
        return JSON.stringify({initialized: true});
    }
    // Called only after the synthetic initialization above. Never return text.
    var text = board.stringForType($.NSPasteboardTypeString);
    var matches = !text.isNil() && ObjC.unwrap(text) === argv[1];
    if (argv[0] === 'clear-fixture') {
        // Copy may have failed after initialization. Both values belong to this test.
        var initialized = !text.isNil() && ObjC.unwrap(text) === 'Polymath synthetic clipboard fixture';
        var owned = matches || initialized;
        if (owned) board.clearContents;
        return JSON.stringify({cleared: owned});
    }
    var types = ObjC.deepUnwrap(board.types) || [];
    return JSON.stringify({
        matchesFixture: matches,
        concealed: types.indexOf('org.nspasteboard.ConcealedType') !== -1
    });
}
"""


def executable(path: Path) -> Path:
    path = path.expanduser().resolve(strict=True)
    if not path.is_file() or not os.access(path, os.X_OK):
        raise ValueError(f"Expected an existing executable: {path}")
    return path


def digest(path: Path) -> str:
    result = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            result.update(chunk)
    return result.hexdigest()


def clipboard(mode: str, expected: str = "") -> dict:
    result = subprocess.run(
        ["/usr/bin/osascript", "-l", "JavaScript", "-e", CLIPBOARD, mode, expected],
        check=True, capture_output=True, text=True, timeout=10,
    )
    return json.loads(result.stdout)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--expected-tools", type=int, default=188,
                        help="Expected registry size; default reproduces the 188-tool receipt")
    parser.add_argument("--helper", type=Path, default=HELPERS / "mobile-native-helper")
    parser.add_argument("--window-helper", type=Path, default=HELPERS / "mobile-window")
    parser.add_argument("--output", type=Path, default=ROOT / "artifacts/utilities-native")
    args = parser.parse_args()
    if args.expected_tools < 1:
        parser.error("Expected tool count must be positive")
    if sys.platform != "darwin":
        parser.error("This native acceptance script requires macOS")
    binary, helper, window_helper = map(executable, (args.binary, args.helper, args.window_helper))
    args.output.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix="run-", dir=args.output.resolve()))
    endpoint = output / "control.json"
    spec = importlib.util.spec_from_file_location("utilities_test_bridge", ROOT / "packaging/agent_bridge.py")
    bridge = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(bridge)
    report = {
        "status": "running", "checks": [], "binary": str(binary),
        "binarySha256": digest(binary), "mode": "desktop --mobile-preview",
        "deviceTested": False, "output": str(output),
        "limitations": [
            "Screenshots require human visual review; this script does not grade design quality.",
            "Android lifecycle, IME, TalkBack and real touch scrolling are not tested.",
            "Clipboard exclusion metadata is checked, not third-party clipboard manager behavior.",
        ],
    }
    process = None
    expected_clipboard = None
    fixture_initialized = False

    def call(method, params=None):
        if process is None or process.poll() is not None:
            raise AssertionError("The owned candidate is not running")
        discovery = json.loads(endpoint.read_text())
        if discovery.get("pid") != process.pid or discovery.get("host") != "127.0.0.1":
            raise AssertionError("Endpoint does not identify the owned loopback process")
        return bridge.request(endpoint, method, params)

    class UtilitiesNative(Native):
        def _activate(self, raise_window):
            if self.endpoint and self.endpoint.exists():
                call("app.window.show")
                time.sleep(.15)

        def shot(self, name):
            self.window_title = "Polymath — Utilities"
            return super().shot(name)

        def click_phrase(self, label):
            self.raise_window()
            path, _ = self.shot("copy-control")
            matches = json.loads(self.call("ocr-phrase", str(path), label))
            if len(matches) != 1:
                raise AssertionError(f"Expected one visible {label} control, found {len(matches)}")
            box, bounds = matches[0], self.window["bounds"]
            self.event("click", bounds["X"] + (box["x"] + box["width"] / 2) * bounds["Width"],
                       bounds["Y"] + (1 - box["y"] - box["height"] / 2) * bounds["Height"])

    native = UtilitiesNative(binary, helper, output, report)

    def wait(predicate, seconds=35):
        deadline = time.monotonic() + seconds
        while time.monotonic() < deadline:
            if process.poll() is not None:
                raise AssertionError("Candidate exited unexpectedly; inspect app.log")
            value = predicate()
            if value:
                return value
            time.sleep(.15)
        raise AssertionError("Timed out waiting for the owned candidate")

    def result():
        def finished():
            state = call("app.utilities.inspect")
            if state.get("running"):
                return None
            if state.get("error"):
                raise AssertionError(f"Synthetic utility failed: {state['error']}")
            return state
        return wait(finished)

    def resize(width, height):
        call("app.window.show")
        subprocess.run([str(window_helper), str(process.pid), str(width), str(height)],
                       check=True, capture_output=True, text=True, timeout=20)
        time.sleep(.4)
        native.shot("viewport-check")
        bounds = native.window["bounds"]
        if abs(bounds["Width"] - width) > 8 or abs(bounds["Height"] - height) > 35:
            raise AssertionError(f"Requested {width}x{height} viewport was not applied")

    def scroll(pixels):
        native.raise_window()
        bounds = native.window["bounds"]
        # Scroll the form gutter, outside multiline fields' own scroll areas.
        native.event("scroll", bounds["X"] + bounds["Width"] - 10,
                     bounds["Y"] + bounds["Height"] * .75, 0, pixels, "", "pixel")

    def reach_control(label, screenshot):
        for _ in range(8):
            path, _ = native.shot(screenshot)
            if json.loads(native.call("ocr-phrase", str(path), label)):
                return
            scroll(-350)
        raise AssertionError(f"{label} was not reachable by native form scrolling")

    # Avoid recovery, preference writes and clipboard-history helper startup.
    # Inherit only ordinary runtime paths, never ambient app control settings.
    env = {key: os.environ[key] for key in ("PATH", "HOME", "TMPDIR", "LANG", "LC_CTYPE") if key in os.environ}
    env.update(POLYMATH_NO_PREFS="1", PDFCRAFT_SYSTEM_FONTS="0",
               POLYMATH_DATA_DIR=str(output / "app-data"))
    try:
        with (output / "app.log").open("w") as log:
            process = subprocess.Popen([str(binary), "--mobile-preview", "--control", str(endpoint)],
                                       env=env, stdout=log, stderr=log)
        native.process, native.endpoint = process, endpoint
        report["pid"] = process.pid
        wait(endpoint.is_file, 60)
        if stat.S_IMODE(endpoint.stat().st_mode) != 0o600:
            raise AssertionError("Control discovery file is not private")
        catalogue = call("app.utilities.list")["tools"]
        if len(catalogue) != args.expected_tools or len({tool["id"] for tool in catalogue}) != args.expected_tools:
            raise AssertionError(f"Expected exactly {args.expected_tools} distinct registered utilities")
        report["checks"].append({"name": "catalogue-count", "status": "passed", "count": args.expected_tools})
        call("app.utilities.run", {"id": "uppercase", "input": "Polymath synthetic alpha"})
        if result()["output"] != "POLYMATH SYNTHETIC ALPHA":
            raise AssertionError("Uppercase result differs from synthetic fixture")
        report["checks"].append({"name": "uppercase", "status": "passed"})

        large = 900719925474099312345678901234567890
        source = json.dumps({"z": large, "a": "retained synthetic draft"})
        call("app.utilities.run", {"id": "json-formatter", "input": source})
        if json.loads(result()["output"]) != json.loads(source):
            raise AssertionError("JSON formatter changed the exact large integer")
        report["checks"].append({"name": "json-exact-large-integer", "status": "passed"})
        call("app.utilities.run", {"id": "json-formatter", "parameters": {"indent": "4 spaces"}})
        updated = result()["output"]
        if json.loads(updated) != json.loads(source) or '\n    "a"' not in updated:
            raise AssertionError("Parameters-only request did not preserve the draft and apply indentation")
        report["checks"].append({"name": "parameters-only-preserves-draft", "status": "passed"})

        call("app.utilities.run", {
            "id": "utm-cleaner",
            "input": "https://example.com/read?x=a%20b&utm_source=email&x=a+b&flag#part",
        })
        if result()["output"] != "https://example.com/read?x=a%20b&x=a+b&flag#part":
            raise AssertionError("UTM cleaning changed unrelated raw query components")
        report["checks"].append({"name": "utm-raw-query-preservation", "status": "passed"})
        call("app.utilities.run", {
            "id": "percentile-calculator", "input": ",".join(map(str, range(1, 101))),
            "parameters": {"percentile": "7", "method": "Nearest rank"},
        })
        if json.loads(result()["output"])["value"] != 7:
            raise AssertionError("Nearest-rank 7% selected the wrong observation")
        report["checks"].append({"name": "nearest-rank-decimal-boundary", "status": "passed"})
        call("app.utilities.run", {
            "id": "split-bill", "parameters": {"total": "100.00", "people": "3"},
        })
        split = json.loads(result()["output"])
        if (split["lower_share"], split["higher_share"], split["people_paying_higher_share"]) != ("33.33", "33.34", 1):
            raise AssertionError("Bill split did not preserve all cents")
        report["checks"].append({"name": "bill-split-exact-cents", "status": "passed"})
        call("app.utilities.run", {
            "id": "mock-json", "input": json.dumps([
                {"name": "id", "type": "sequence", "start": 9007199254740993, "step": 1},
            ]), "parameters": {"rows": "2"},
        })
        if json.loads(result()["output"]) != [{"id": 9007199254740993}, {"id": 9007199254740994}]:
            raise AssertionError("Mock generator changed exact sequence integers")
        report["checks"].append({"name": "mock-json-exact-sequence", "status": "passed"})
        call("app.utilities.run", {"id": "cursive-text-generator", "input": "BE"})
        if result()["output"] != "ℬℰ":
            raise AssertionError("Script generator did not use assigned Unicode letters")
        report["checks"].append({"name": "unicode-script-exceptions", "status": "passed"})
        call("app.utilities.open", {"id": "percentile-calculator"})
        call("app.theme", {"dark": False})
        resize(412, 850)
        scroll(1800)
        native.expect("utilities-percentile-412x850-light", "Percentile")
        report["checks"].append({"name": "percentile-phone-form", "status": "captured", "visualReview": "pending"})

        call("app.utilities.open", {"id": "uppercase"})
        for dark in (False, True):
            call("app.theme", {"dark": dark})
            for width, height in ((320, 640), (412, 850)):
                resize(width, height)
                scroll(1800)
                name = f"utilities-{width}x{height}-{'dark' if dark else 'light'}"
                native.expect(name + "-top", "Uppercase")
                reach_control("Copy result", name + "-result")
                native.expect(name + "-result", "Copy result")
                report["checks"].append({"name": name, "status": "captured", "visualReview": "pending"})

        # The UUID is generated solely for this test and is not a credential.
        resize(412, 850)
        call("app.utilities.run", {"id": "uuid-generator", "parameters": {"count": "1"}})
        expected_clipboard = result()["output"]
        if not re.fullmatch(r"[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}", expected_clipboard.strip()):
            raise AssertionError("UUID generator did not return one version-4 UUID")
        # Initialize before any reads, including when a later UI click fails.
        clipboard("initialize")
        fixture_initialized = True
        for attempt in range(6):
            path, _ = native.shot("uuid-before-copy")
            if json.loads(native.call("ocr-phrase", str(path), "Copy result")):
                break
            scroll(-350)
        else:
            raise AssertionError("Copy result was not reachable by native scrolling")
        native.click_phrase("Copy result")
        def copied():
            observed = clipboard("inspect", expected_clipboard)
            return observed if observed.get("matchesFixture") and observed.get("concealed") else None
        wait(copied, 10)
        result()
        native.shot("uuid-after-sensitive-copy")
        report["checks"].append({"name": "native-uuid-copy", "status": "passed",
                                 "exactSyntheticResult": True, "concealedTypePresent": True})
        report["status"] = "passed"
    except Exception as error:
        report.update(status="failed", error=str(error))
        if process is not None and process.poll() is None and endpoint.exists():
            try:
                native.shot("failure")
            except Exception:
                report["failureScreenshot"] = "unavailable"
    finally:
        if fixture_initialized:
            try:
                # Do not clear a later, unrelated clipboard update.
                clipboard("clear-fixture", expected_clipboard or "Polymath synthetic clipboard fixture")
            except Exception:
                report["clipboardCleanup"] = "Synthetic fixture may remain; cleanup did not complete"
        if process is not None and process.poll() is None:
            process.terminate()
            try:
                process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait(timeout=5)
        if endpoint.exists() and process is not None:
            try:
                if json.loads(endpoint.read_text()).get("pid") == process.pid:
                    endpoint.unlink()
            except (OSError, ValueError):
                report["endpointCleanup"] = "Could not verify ownership; left endpoint untouched"
        (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
        print(json.dumps({"status": report["status"], "deviceTested": False,
                          "report": str(output / "report.json")}))
    return 0 if report["status"] == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
