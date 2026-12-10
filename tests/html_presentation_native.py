#!/usr/bin/env python3
"""Native Mac HTML preview/presentation regression against an existing candidate.

Reuses already-built native helpers. Only synthetic local files are opened; no
private decks, clipboard access, external sites, builds or helper compilation.
Requires existing macOS input/capture permissions. Screenshots need visual review.
Captures verify ownership without activation. Only explicitly refused pointer
events may retry once after an unchanged owned-window geometry check; keys never retry.
"""
from __future__ import annotations

import argparse
import base64
import hashlib
import json
import os
from pathlib import Path
import signal
import socket
import stat
import struct
import subprocess
import sys
import tempfile
import time
import traceback
import zlib

from native_ui_helper import Native
from native_control_geometry import inspect_button
from html_end_show_geometry import end_show_geometry, contains

ROOT = Path(__file__).resolve().parents[1]
HELPERS = ROOT / "artifacts/mobile-shell-native"


def require(condition, message):
    if not condition:
        raise AssertionError(message)


def digest(path):
    value = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            value.update(chunk)
    return value.hexdigest()


def png():
    def chunk(kind, data):
        return struct.pack("!I", len(data)) + kind + data + struct.pack("!I", zlib.crc32(kind + data) & 0xffffffff)
    rows = []
    for y in range(64):
        rows.append(b"\0" + b"".join(bytes((0, 152, 210) if (x // 16 + y // 16) % 2 else (248, 174, 35)) for x in range(64)))
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack("!IIBBBBB", 64, 64, 8, 2, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(b"".join(rows))) + chunk(b"IEND", b""))


def fixtures(folder):
    folder.mkdir(mode=0o700)
    (folder / "local.css").write_text('''
.fixture { box-sizing: border-box; width: 1920px; height: 1080px; padding: 110px;
 background: #f2f5f8; color: #182839; font: 48px Arial, sans-serif; }
.fixture h1 { margin: 0 0 70px; font-size: 96px; }
.local-style::before { content: "LOCAL STYLE READY"; }
.fixture img { display: block; width: 280px; height: 280px; margin-top: 60px; }
''')
    (folder / "local.png").write_bytes(png())
    def slide(title):
        return f'<article class="fixture"><h1>{title}</h1><p class="local-style"></p><img src="local.png" alt="Synthetic blue and amber checker"></article>'
    def document(title, body):
        return f'<!doctype html><html><head><meta charset="utf-8"><title>{title}</title><link rel="stylesheet" href="local.css"></head><body>{body}</body></html>'
    folio = ''.join(f'<template id="slide-{number}" aria-label="{title}">{slide(title)}</template>'
                    for number, title in [(7, "FOLIO ALPHA"), (2, "FOLIO BETA"), (9, "FOLIO GAMMA")])
    reveal = '<div class="reveal"><div class="slides"><section>'
    reveal += ''.join(f'<section aria-label="{title}">{slide(title)}</section>' for title in ("REVEAL ALPHA", "REVEAL BETA"))
    reveal += f'</section><section aria-label="REVEAL GAMMA">{slide("REVEAL GAMMA")}</section></div></div>'
    (folder / "folio.html").write_text(document("Synthetic template deck", folio))
    (folder / "reveal.html").write_text(document("Synthetic Reveal deck", reveal))
    (folder / "small-four-three.html").write_text('''<!doctype html><html><body>
<template id="slide-1"><svg xmlns="http://www.w3.org/2000/svg" width="960" height="720" viewBox="0 0 960 720">
<rect width="960" height="720" fill="#e7f2f6"/><rect x="8" y="8" width="944" height="704" fill="none" stroke="#12658c" stroke-width="12"/>
<g fill="#142a35" font-family="Arial,sans-serif" font-size="32">
<text x="60" y="70">CORNER A</text><text x="900" y="70" text-anchor="end">CORNER B</text>
<text x="60" y="680">CORNER C</text><text x="900" y="680" text-anchor="end">CORNER D</text>
<text x="480" y="360" text-anchor="middle" font-size="52">FOUR THREE FIT</text></g></svg></template>
</body></html>''')
    (folder / "isolated-css.html").write_text('''<!doctype html><html><head><style>
:root { --fixture-note: "ROOT TOKENS READY"; --fixture-ink: #17384a; }
body { max-width: 320px; width: 320px; margin: 0; }
.reveal, .slides { display: none !important; }
.fixture { box-sizing: border-box; width: 1920px; height: 1080px; padding: 100px;
 background: #eef4f7; color: var(--fixture-ink); font: 54px Arial,sans-serif; }
.fixture h1 { font-size: 90px; }.root-token::before { content: var(--fixture-note); }
</style></head><body><template id="slide-1"><article class="fixture">
<h1>ISOLATED CSS PASS</h1><p class="root-token"></p><p>Outer slide frame stays visible.</p>
</article></template></body></html>''')
    paragraphs = ''.join(f'<p>Document paragraph {index:02d}. Synthetic local reading content.</p>' for index in range(1, 25))
    (folder / "long-document.html").write_text('''<!doctype html><html><head><style>
body { font: 24px Arial,sans-serif; color: #16323d; background: white; padding: 24px; }
h1 { font-size: 36px; } p { margin: 0 0 100px; }
</style></head><body><h1>DOCUMENT START MARKER</h1>''' + paragraphs +
        '<h1>DOCUMENT END MARKER</h1></body></html>')
    packet_css = '''.packet { box-sizing:border-box;width:1920px;height:1080px;padding:100px;
background:#f4f7f9;color:#163448;font:48px Arial,sans-serif; }
.packet h1 { margin:0 0 45px;font-size:86px; }.packet p { margin:30px 0; }
.embedded-style::before { content:"EMBEDDED CSS READY"; }.packet img { width:220px;height:220px; }'''
    packet = {"deck": {"name": "Synthetic packed presentation",
        "source": '<head><link rel="stylesheet" href="assets/packet.css"></head><template id="slide-0">STALE SOURCE SLIDE</template>',
        "slides": [
            {"id": "b", "title": "Packed first", "html": '<article class="packet"><h1>PACKED FIRST</h1><p>ANCHOR LABEL</p><p data-node="saved-label">OLD SAVED LABEL</p><p class="embedded-style"></p><img src="assets/checker.png" alt="Embedded synthetic checker"></article>'},
            {"id": "a", "title": "Packed second", "html": '<article class="packet"><h1>PACKED SECOND</h1><p class="embedded-style"></p><img src="assets/checker.png" alt="Embedded synthetic checker"></article>'}],
        "metadata": {"saved-label": {"text": "OLD SAVED LABEL", "htmlText": True, "size": 48}},
        "edits": {"saved-label": {"text": "SAVED TEXT READY", "matrix": [1, 0, 0, 1, 480, 0]}}},
        "assets": {"assets/packet.css": base64.b64encode(packet_css.encode()).decode(),
                   "assets/checker.png": base64.b64encode(png()).decode()}}
    packet_json = json.dumps(packet, separators=(",", ":")).replace("<", "\\u003c")
    (folder / "packed.html").write_text('<!doctype html><script type="application/json" id="folio-package">' + packet_json + '</script><script>throw new Error("Imported script must stay inactive")</script>')
    return {path.name: digest(path) for path in sorted(folder.iterdir())}


def executable(path):
    path = path.expanduser().resolve(strict=True)
    require(path.is_file() and os.access(path, os.X_OK), "An existing executable is required")
    return path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--helper", type=Path, default=HELPERS / "mobile-native-helper")
    parser.add_argument("--activation-helper", type=Path, default=HELPERS / "activate-owned")
    parser.add_argument("--output", type=Path, default=ROOT / "artifacts/html-presentation-native")
    parser.add_argument("--timeout", type=int, default=360)
    args = parser.parse_args()
    if sys.platform != "darwin" or not 60 <= args.timeout <= 600:
        parser.error("Requires macOS and timeout 60–600 seconds")
    binary, helper, activation_helper = map(executable, (args.binary, args.helper, args.activation_helper))
    require(not binary.is_relative_to(Path("/Applications")), "Use a candidate outside Applications")
    args.output.mkdir(parents=True, exist_ok=True)
    output = Path(tempfile.mkdtemp(prefix="run-", dir=args.output.resolve()))
    folder = output / "fixtures"
    before = fixtures(folder)
    endpoint = output / "control.json"
    report = {"status": "running", "checks": [], "binary": str(binary), "binarySha256": digest(binary),
              "harnessSha256": digest(Path(__file__)), "helperSha256": digest(helper),
              "activationHelperSha256": digest(activation_helper),
              "endShowGeometryHelperSha256": digest(Path(__file__).with_name("html_end_show_geometry.py")),
              "fixturesBefore": before,
              "fixtureCount": len(before), "fixtureBytes": sum(path.stat().st_size for path in folder.iterdir()),
              "requestedWindowPoints": {"width": 1100, "height": 760},
              "visualReview": {"status": "pending", "requiredScreenshots": []},
              "limitations": [
                  "Synthetic template/Reveal, packed JSON, SVG and plain HTML fixtures only; no private assets or imported JavaScript execution.",
                  "Local CSS has a visible OCR marker; the linked PNG appearance needs human screenshot review.",
                  "No external URL requests, packet capture or independent network-isolation/security-audit claim.",
                  "No Android/Windows, multiple displays, media playback or every HTML/CSS feature acceptance.",
                  "End Show prefers unique AX geometry; unavailable AX may use fresh app-reported button geometry checked against the owned capture window, never OCR coordinates."]}
    process = None
    candidate_log = None
    started = time.monotonic()
    deadline = started + args.timeout

    def budget():
        require(time.monotonic() < deadline, "Native test deadline exceeded")
        images = sum(path.stat().st_size for path in output.glob("*.png"))
        total = sum(path.stat().st_size for path in output.rglob("*") if path.is_file())
        require(images <= 128 * 1024 * 1024 and total <= 180 * 1024 * 1024, "Native artifact budget exceeded")

    def discovery():
        require(process is not None and process.poll() is None, "Owned candidate exited unexpectedly")
        metadata = endpoint.lstat()
        require(stat.S_ISREG(metadata.st_mode) and stat.S_IMODE(metadata.st_mode) == 0o600
                and metadata.st_uid == os.getuid() and metadata.st_size <= 8192, "Endpoint is not private")
        record = json.loads(endpoint.read_text())
        require(record.get("pid") == process.pid and record.get("host") == "127.0.0.1", "Wrong endpoint owner/host")
        require(type(record.get("port")) is int and 1 <= record["port"] <= 65535 and isinstance(record.get("token"), str), "Invalid endpoint")
        return record

    def call(method, params=None):
        budget()
        record = discovery()
        with socket.create_connection(("127.0.0.1", record["port"]), timeout=5) as connection:
            connection.settimeout(8)
            connection.sendall((json.dumps({"id": 1, "token": record["token"], "method": method, "params": params or {}}) + "\n").encode())
            with connection.makefile("rb") as stream:
                raw = stream.readline(2 * 1024 * 1024 + 1)
        require(len(raw) <= 2 * 1024 * 1024 and raw.endswith(b"\n"), "Invalid control response")
        response = json.loads(raw)
        require(response.get("ok") is True, "Candidate rejected control request")
        return response.get("result")

    class HtmlNative(Native):
        def _activate(self, raise_window):
            budget()
            discovery()
            if not raise_window:
                # Native.shot calls this observer path. Capturing a fullscreen
                # child must not change its Space, key window or responder.
                return
            call("app.window.show")
            time.sleep(.15)
            result = subprocess.run([str(activation_helper), str(self.process.pid), "Polymath — Reader"],
                                    capture_output=True, text=True, timeout=8)
            require(result.returncode == 0, "Owned Reader window could not be raised: " + result.stdout[-500:])

        def event(self, kind, *args):
            for attempt in range(2):
                budget()
                discovery()
                result = json.loads(self.call(str(self.process.pid), kind, *map(str, args)))
                if result.get("status") == "posted":
                    report.setdefault("nativeEventCounts", {}).setdefault(kind, 0)
                    report["nativeEventCounts"][kind] += 1
                    time.sleep(.12)
                    return
                report.setdefault("nativeRefusals", []).append({"kind": kind, "attempt": attempt, "result": result})
                retryable = result.get("status") == "skipped" and result.get("reason") in (
                    "The test-owned app is not foreground for native input",
                    "Pointer target is not the test-owned foreground window",
                )
                if attempt == 0 and retryable and kind in {"click", "scroll"}:
                    # The helper explicitly posted nothing. Re-establish owned
                    # pointer input only if its measured screen point is still
                    # valid. Never retry keys after focus may have changed.
                    before = dict(self.window) if self.window else None
                    before_bounds = dict(before.get("bounds", {})) if before else {}
                    require(before and all(key in before_bounds for key in ("X", "Y", "Width", "Height")),
                            "Pointer recovery requires previously measured owned bounds")
                    self.raise_window()
                    self.shot("pointer-recovery")
                    after = self.window
                    require(after.get("id") == before.get("id")
                            and after.get("title") == "Polymath — Reader"
                            and after.get("onScreen") is True
                            and all(abs(after["bounds"][key] - before_bounds[key]) <= 1
                                    for key in ("X", "Y", "Width", "Height")),
                            "Owned Reader window moved during recovery; stale pointer rejected")
                    report.setdefault("pointerRecoveries", []).append({"kind": kind,
                        "windowId": after.get("id"), "bounds": dict(after["bounds"]), "unchanged": True})
                    continue
                raise AssertionError("Native input refused; no event posted: " + str(result.get("reason")))

        def shot(self, name):
            budget()
            result = super().shot(name)
            budget()
            return result

        def click_end_show(self):
            self.raise_window()
            ax_geometry = inspect_button(self.process.pid, "Polymath — Reader", "End Show")
            report.setdefault("endShowAccessibility", []).append(ax_geometry)
            require(ax_geometry.get("status") in ("matched", "limited", "no_match", "missing_geometry"),
                    "End Show AX ownership/uniqueness refused: " + str(ax_geometry.get("status")))
            require(len(ax_geometry.get("matches", [])) <= 1,
                    "End Show AX inspection found multiple matches")
            require(not any(match.get("enabled") is False for match in ax_geometry.get("matches", [])),
                    "End Show AX control is disabled")
            # Bracket an owned, exact-title capture with current app geometry.
            # The PNG is retained as evidence only; its padding/pixels never
            # determine this click. Bounded retries observe settling, never click.
            until = min(deadline, time.monotonic() + 12)
            resolved = None
            for attempt in range(3):
                budget()
                require(time.monotonic() < until, "End Show geometry did not settle")
                begun = time.monotonic()
                before_state = call("app.html.inspect")
                capture = output / "end-show-locate.png"
                self.window = json.loads(self.call(str(self.process.pid), "capture-window", str(capture),
                                                   "Polymath — Reader"))
                budget()
                after_state = call("app.html.inspect")
                elapsed = time.monotonic() - begun
                try:
                    resolved = end_show_geometry(before_state, after_state, self.window, elapsed)
                    break
                except ValueError as error:
                    report.setdefault("endShowGeometryRefusals", []).append({
                        "attempt": attempt, "reason": str(error), "captureSeconds": elapsed,
                        "before": before_state.get("geometry"), "after": after_state.get("geometry"),
                        "window": self.window,
                    })
                    if attempt == 2:
                        raise AssertionError("End Show geometry refused: " + str(error)) from error
                    time.sleep(.15)
            require(resolved is not None, "End Show geometry unavailable")
            point = resolved["point"]
            route = "verified-app-button-rect"
            if ax_geometry["status"] == "matched":
                match = ax_geometry["matches"][0]
                require(match.get("enabled") is True, "End Show AX enabled state unavailable")
                point = match.get("point")
                require(isinstance(point, dict) and type(point.get("x")) in (int, float)
                        and type(point.get("y")) in (int, float), "End Show AX point unavailable")
                require(contains(resolved["screenRect"], (point["x"], point["y"], point["x"], point["y"])),
                        "End Show AX point disagrees with the current actual button")
                route = "unique-AX-button"
            report.setdefault("controlClicks", []).append({
                "label": "End Show", "bounds": self.window["bounds"],
                "point": [point["x"], point["y"]], "route": route,
                "accessibility": ax_geometry, "verifiedGeometry": resolved,
                "capture": str(capture), "stableGeometry": True,
            })
            # One post attempt: the compiled helper still checks foreground PID
            # and pointer ownership. A refusal must not raise/retry with stale
            # coordinates. No app command substitutes for this native click.
            event = json.loads(self.call(str(self.process.pid), "click", str(point["x"]), str(point["y"])))
            require(event.get("status") == "posted", "End Show native click refused: " + str(event.get("reason")))
            report.setdefault("nativeEventCounts", {}).setdefault("click", 0)
            report["nativeEventCounts"]["click"] += 1
            time.sleep(.12)

        def click_control(self, label):
            if label == "End Show":
                self.click_end_show()
                return
            self.raise_window()
            # Other toolbar controls retain their existing stable OCR route.
            previous = None
            until = min(deadline, time.monotonic() + 8)
            while time.monotonic() < until:
                path, _ = self.shot("control-locate")
                matches = json.loads(self.call("ocr-phrase", str(path), label))
                matches = [box for box in matches if box["y"] > .65]
                if len(matches) != 1:
                    previous = None
                    time.sleep(.2)
                    continue
                box, bounds = matches[0], dict(self.window["bounds"])
                point = (bounds["X"] + (box["x"] + box["width"] / 2) * bounds["Width"],
                         bounds["Y"] + (1 - box["y"] - box["height"] / 2) * bounds["Height"])
                geometry = tuple(bounds[key] for key in ("X", "Y", "Width", "Height")) + point
                if previous is not None and all(abs(a - b) < 2 for a, b in zip(previous, geometry)):
                    report.setdefault("controlClicks", []).append({
                        "label": label, "bounds": bounds, "point": point,
                        "ocrPoint": geometry[-2:], "stableGeometry": True,
                    })
                    self.event("click", *point)
                    return
                previous = geometry
                time.sleep(.2)
            raise AssertionError("Toolbar control did not settle: " + label)

        def focus_canvas(self):
            self.shot("canvas-focus")
            bounds = self.window["bounds"]
            self.event("click", bounds["X"] + bounds["Width"] * .5,
                       bounds["Y"] + bounds["Height"] * .6)

    native = HtmlNative(binary, helper, output, report)
    native.window_title = "Polymath — Reader"

    def wait_state(**expected):
        until = min(deadline, time.monotonic() + 20)
        while time.monotonic() < until:
            state = call("app.html.inspect")
            report["lastHtmlState"] = {key: state.get(key) for key in (
                "path", "preview", "presenting", "slide", "slide_count", "error", "fullscreen", "native", "geometry")}
            require(state.get("error") is None, "HTML preview returned an error")
            require(all(key in state for key in expected), "Missing HTML inspection field")
            if all(state[key] == value for key, value in expected.items()):
                return state
            time.sleep(.15)
        raise AssertionError("HTML state did not reach expected transition")

    def ready(slide, count=3):
        state = wait_state(preview=True, slide=slide, slide_count=count)
        until = min(deadline, time.monotonic() + 20)
        while time.monotonic() < until:
            if state.get("native", {}).get("ready") is True and state["native"].get("visible") is True:
                return state
            time.sleep(.15)
            state = call("app.html.inspect")
        raise AssertionError("Native HTML child did not become ready and visible")

    def check(name, **details):
        report["checks"].append({"name": name, "status": "passed", **details})

    def review_capture(name, expected):
        report["visualReview"]["requiredScreenshots"].append({
            "path": str(output / (name + ".png")), "expected": expected,
            "windowBounds": native.window["bounds"],
            "capturePixels": {"width": native.window["width"], "height": native.window["height"]},
        })

    def open_preview(name, count=1):
        source = folder / (name + ".html")
        call("app.open", {"path": str(source)})
        wait_state(path=str(source), preview=False, presenting=False, fullscreen=False)
        native.click_control("Preview HTML")
        ready(0, count=count)

    def assert_four_three_fit(name):
        # OCR geometry catches a small SVG occupying only a corner of a fixed
        # 1920x1080 stage, and catches a4:3 page stretched to16:9. State alone
        # cannot validate either failure. Border/color/centering still need review.
        path, _ = native.shot(name)
        corners = {}
        for marker in ("CORNER A", "CORNER B", "CORNER C", "CORNER D"):
            matches = json.loads(native.call("ocr-phrase", str(path), marker))
            require(len(matches) == 1, "Missing or repeated SVG corner marker: " + marker)
            box = matches[0]
            corners[marker] = (box["x"] + box["width"] / 2, box["y"] + box["height"] / 2)
        dx = (corners["CORNER B"][0] + corners["CORNER D"][0] - corners["CORNER A"][0] - corners["CORNER C"][0]) / 2
        dy = (corners["CORNER A"][1] + corners["CORNER B"][1] - corners["CORNER C"][1] - corners["CORNER D"][1]) / 2
        require(dx > .55 or dy > .55, "Small SVG did not fill the available reading area")
        ratio = dx * native.window["width"] / (dy * native.window["height"])
        require(.95 <= ratio <= 1.25, "SVG corner geometry indicates cropping or stretched proportions")
        check(name + "-rendered-geometry", cornerCenters=corners, centerSpanRatio=ratio,
              screenshot=str(path), validation="Native OCR geometry; screenshot review also required")
        review_capture(name, "Entire4:3 border visible, centered and fitted; all corner labels visible; no stretched text")

    def chrome_restored(name):
        state = wait_state(preview=True, presenting=False, fullscreen=False)
        require(process.poll() is None, "Ending presentation quit the app")
        native.expect(name, "Reader", "Home", "Present", timeout=12)
        check(name + "-state", state=state)

    env = {key: os.environ[key] for key in ("PATH", "HOME", "TMPDIR", "LANG", "LC_CTYPE") if key in os.environ}
    env.update(POLYMATH_NO_PREFS="1", PDFCRAFT_SYSTEM_FONTS="0", POLYMATH_DATA_DIR=str(output / "app-data"))
    previous_handler = signal.getsignal(signal.SIGALRM)
    def timed_out(_signal, _frame):
        raise AssertionError("Native test wall-time limit reached")
    signal.signal(signal.SIGALRM, timed_out)
    signal.setitimer(signal.ITIMER_REAL, args.timeout)
    try:
        candidate_log = (output / "candidate.log").open("wb")
        process = subprocess.Popen([str(binary), "--control", str(endpoint)], env=env, cwd=output,
                                   stdin=subprocess.DEVNULL, stdout=candidate_log, stderr=subprocess.STDOUT)
        native.process, native.endpoint = process, endpoint
        report["ownedPid"] = process.pid
        startup = min(deadline, time.monotonic() + 60)
        while not endpoint.is_file():
            require(process.poll() is None and time.monotonic() < startup, "Candidate startup failed")
            time.sleep(.1)
        discovery()
        call("app.window.show")
        for name in ("folio", "reveal"):
            source = folder / (name + ".html")
            prefix = name.upper()
            call("app.open", {"path": str(source)})
            if name == "folio":
                sized = subprocess.run([str(activation_helper), str(process.pid), "Polymath — Reader", "--size", "1100", "760"],
                                       capture_output=True, text=True, timeout=20)
                report["windowSetup"] = json.loads(sized.stdout)
                require(sized.returncode == 0, "Owned Reader window setup failed: " + sized.stdout[-500:])
            state = wait_state(path=str(source), preview=False, presenting=False, fullscreen=False)
            require(state.get("native", {}).get("visible") is False, "HTML child visible before explicit preview")
            native.expect(name + "-source", "Preview HTML", timeout=12)
            check(name + "-explicit-preview-required")
            native.click_control("Preview HTML")
            ready(0)
            native.expect(name + "-preview", prefix + " ALPHA", "LOCAL STYLE READY", timeout=15)
            native.click_control("Next")
            ready(1)
            native.expect(name + "-next", prefix + " BETA", timeout=12)
            native.click_control("Previous")
            ready(0)
            native.expect(name + "-previous", prefix + " ALPHA", timeout=12)
            # Send real keys while the native WKWebView has focus.
            native.focus_canvas()
            native.event("keymod", 124, "")
            ready(1)
            native.event("keymod", 124, "")
            ready(2)
            native.expect(name + "-last", prefix + " GAMMA", timeout=12)
            native.focus_canvas()
            native.event("keymod", 123, "")
            ready(1)
            check(name + "-native-arrow-navigation")
            native.click_control("Present")
            wait_state(preview=True, presenting=True, fullscreen=True, slide=1)
            native.expect(name + "-present", prefix + " BETA", "End Show", timeout=12)
            native.expect_absent(name + "-present-chrome", "Home", timeout=10)
            native.focus_canvas()
            native.event("keymod", 53, "")
            chrome_restored(name + "-escape-restores-reader")
            native.click_control("Present")
            wait_state(preview=True, presenting=True, fullscreen=True)
            report.setdefault("beforeEndShow", []).append(call("app.html.inspect"))
            native.click_control("End Show")
            chrome_restored(name + "-end-show-restores-reader")
            native.click_control("Source")
            state = wait_state(preview=False, presenting=False, fullscreen=False)
            require(state.get("native", {}).get("visible") is False, "HTML child not hidden on source return")
            native.expect(name + "-source-restored", "Preview HTML", timeout=12)
            check(name + "-source-return-hides-child")
        open_preview("packed", count=2)
        native.expect("packed-first", "PACKED FIRST", "EMBEDDED CSS READY", "SAVED TEXT READY", "ANCHOR LABEL", timeout=15)
        path, _ = native.shot("packed-saved-edits")
        centers = {}
        for label in ("SAVED TEXT READY", "ANCHOR LABEL"):
            matches = json.loads(native.call("ocr-phrase", str(path), label))
            require(len(matches) == 1, "Missing packed edit marker: " + label)
            centers[label] = matches[0]["x"]
        require(centers["SAVED TEXT READY"] - centers["ANCHOR LABEL"] > .15,
                "Saved translation matrix was not visible in the native preview")
        native.expect_absent("packed-no-old-text", "OLD SAVED LABEL", timeout=8)
        native.expect_absent("packed-no-stale-source", "STALE SOURCE SLIDE", timeout=8)
        review_capture("packed-saved-edits", "Embedded checker PNG and CSS visible; saved label translated right of anchor; original label replaced")
        native.click_control("Next")
        ready(1, count=2)
        native.expect("packed-second", "PACKED SECOND", "EMBEDDED CSS READY", timeout=12)
        check("packed-authoritative-order-and-saved-edits", validation="Native OCR order, changed label and translated label position; embedded image requires screenshot review")
        open_preview("small-four-three")
        native.expect("small-four-three-preview", "FOUR THREE FIT", "CORNER A", "CORNER B", "CORNER C", "CORNER D", timeout=15)
        assert_four_three_fit("small-four-three-fit")
        open_preview("isolated-css")
        native.expect("isolated-css-preview", "ISOLATED CSS PASS", "ROOT TOKENS READY", timeout=15)
        review_capture("isolated-css-preview", "Document theme variable text visible; imported .reveal/.slides/body CSS does not hide or shrink the outer viewer")
        check("global-css-and-root-variables-rendered", validation="Visible native OCR markers, not state only")
        open_preview("long-document")
        native.expect("long-document-top", "DOCUMENT START MARKER", "Document paragraph 01", timeout=15)
        native.expect_absent("long-document-start-no-end", "DOCUMENT END MARKER", timeout=8)
        review_capture("long-document-top", "Normal readable text size across the reading area; long page extends below viewport")
        native.focus_canvas()
        bounds = native.window["bounds"]
        for _ in range(3):
            native.event("scroll", bounds["X"] + bounds["Width"] * .65,
                         bounds["Y"] + bounds["Height"] * .65, 0, -1800, "", "pixel")
        native.expect("long-document-bottom", "DOCUMENT END MARKER", timeout=15)
        native.expect_absent("long-document-bottom-no-start", "DOCUMENT START MARKER", timeout=8)
        review_capture("long-document-bottom", "Last document heading visible after real wheel events; content is scrollable, not clipped")
        check("long-document-native-wheel-scroll", validation="Different top/bottom OCR markers after real bounded wheel events")
        native.click_control("Present")
        wait_state(preview=True, presenting=True, fullscreen=True)
        # No canvas click here: Present must transfer keyboard focus itself.
        native.event("keymod", 126, "cmd")
        native.expect("long-document-present-keyboard-top", "DOCUMENT START MARKER", timeout=15)
        review_capture("long-document-present-keyboard-top", "Presentation receives keyboard focus without an extra click; Cmd+Up returns long document to top")
        native.event("keymod", 53, "")
        chrome_restored("long-document-escape-restores-reader")
        report["binarySha256After"] = digest(binary)
        require(report["binarySha256After"] == report["binarySha256"], "Candidate changed during test")
        report["status"] = "passed"
    except (Exception, KeyboardInterrupt) as error:
        report.update(status="failed", error=str(error) if isinstance(error, AssertionError) else type(error).__name__)
        (output / "failure.txt").write_text(traceback.format_exc())
        if process is not None and process.poll() is None and time.monotonic() < deadline - 10:
            try:
                report["failureScreenshot"] = str(native.shot("failure-state")[0])
            except Exception as capture_error:
                report["failureCaptureError"] = type(capture_error).__name__
    finally:
        signal.setitimer(signal.ITIMER_REAL, 0)
        signal.signal(signal.SIGALRM, previous_handler)
        if process is not None and process.poll() is None:
            process.terminate()
            try:
                process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait(timeout=5)
        if candidate_log is not None:
            candidate_log.close()
        if process is not None and endpoint.exists():
            try:
                if not endpoint.is_symlink() and json.loads(endpoint.read_text()).get("pid") == process.pid:
                    endpoint.unlink()
            except (OSError, ValueError):
                report["endpointCleanup"] = "Could not verify ownership"
        after = {path.name: digest(path) for path in sorted(folder.iterdir())}
        report["fixturesAfter"] = after
        report["sourceFilesUnchanged"] = before == after
        if before != after:
            report.update(status="failed", error="Synthetic source or linked assets changed")
        report["durationSeconds"] = round(time.monotonic() - started, 2)
        report["artifactBytes"] = sum(path.stat().st_size for path in output.rglob("*") if path.is_file())
        (output / "report.json").write_text(json.dumps(report, indent=2) + "\n")
        print(json.dumps({"status": report["status"], "report": str(output / "report.json")}))
    return 0 if report["status"] == "passed" else 1


if __name__ == "__main__":
    raise SystemExit(main())
